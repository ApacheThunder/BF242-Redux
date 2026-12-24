subshader "SU37_canopy_Material0" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular true;
	materialDiffuse 1 1 1;
	envmap true;
	twosided true;	
	transparent false;
	texture "texture/vehicle/SU37/SU37_Main";
}
subshader "SU37_canopy_Material1" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular true;
	materialDiffuse 1 1 1;
	materialSpecular 0.156863 0.156863 0.156863;
	materialSpecularPower 0.5;
	envmap true;
	twosided false;	
	transparent true;
	depthWrite false;
	texture "texture/vehicle/SU37/SU37canopyalpha";
}
