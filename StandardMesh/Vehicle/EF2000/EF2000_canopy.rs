subshader "Rafale_canopy_Material0" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular true;
	materialDiffuse 1 1 1;
	materialSpecular 0.156863 0.156863 0.156863;
	materialSpecularPower 0.5;
	envmap true;
	transparent true;
	depthWrite false;
	texture "texture/vehicle/EF2000/EF2000alpha";
}
subshader "Rafale_canopy_Material1" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular true;
	materialDiffuse 1 1 1;
	materialSpecular 0.156863 0.156863 0.156863;
	materialSpecularPower 0.5;
	envmap true;
	transparent true;
	depthWrite false;
	texture "texture/vehicle/EF2000/EF2000alpha";
}
subshader "Rafale_canopy_Material2" "StandardMesh/Default"
{
	
	lighting true;
	lightingSpecular true;
	envmap false;
	twosided true;	
	transparent false;
	texture "texture/vehicle/EF2000/EF2000main";
}