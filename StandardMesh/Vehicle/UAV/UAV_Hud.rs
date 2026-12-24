subshader "RIO_HUD_Material0" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 1 1 1;
	materialSpecular 0.572549 0.572549 0.572549;
	materialSpecularPower 12.5;
	transparent true;
	envmap false;
	blendSrc sourceAlpha; 
	blendDest one;
	depthWrite false;
	alphaTestRef 0.7;
	sortedBlend true;
	texture "texture/Vehicle/UAV/UAV_hud";
}

subshader "RIO_HUD_Material1" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 1 1 1;
	materialSpecular 0.572549 0.572549 0.572549;
	materialSpecularPower 12.5;
	transparent true;
	envmap false;
	blendSrc sourceAlpha; 
	blendDest one;
	depthWrite false;
	alphaTestRef 0.7;
	sortedBlend true;
	texture "texture/Vehicle/UAV/Generic_Sides02";
}

